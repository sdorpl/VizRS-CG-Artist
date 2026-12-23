**English** · [Polski](README.pl.md)

# VizRS CG Artist

Standalone graphics and animation editor for the VizRS suite – scene design for [VizRS CG System](https://github.com/sdorpl/VizRS-CG-System)
(a lightweight Viz Artist equivalent for live TV graphics in OBS). Linux, Windows, macOS (**Tauri 2**: Linux – WebKitGTK 4.1 via wry, Windows – WebView2, macOS – WKWebView).
Trio (taking graphics to air) and the output for OBS belong to VizRS CG System – Artist does not provide them.

- Works **without a server**: scenes, assets, and animation presets are stored in the user directory (`show.json`, `assets/` – the same
  format as the `vizrs` server). Optionally connects to a `vizrs` server (local or on a VPS).
- The canvas renders with the same code as on air (modules from VizRS CG System), plus what a browser cannot provide:
  menus, system "Save As", save prompt on close, crash recovery draft copy, independent windows (several local, others on servers),
  `.cgpack` file associations (and reading legacy `.vizrs.json`), drag-and-drop files, Polish spell-check.
- Graphic-editor-style editing: marquee selection, multi-element editing, resize and rotation handles, alignment and distribution, context menu, on-canvas text editing, reference scenes and links from preview; animation presets and keyframes on a single timeline – [DOKUMENTACJA §4](docs/DOKUMENTACJA.md#4-menu-i-skróty) (in Polish).
- **"Will it go native?"** – the status bar and the scene list show whether the VizRS CG Playout channel will draw a scene with its
  native renderer (light on the CPU) or through Chromium, and why (e.g. a 3D flip preset, a GIF image, a font outside the channel fonts);
  a click on a reason selects the element. Checked when a scene is opened or saved, without a server – [DOKUMENTACJA §4.1](docs/DOKUMENTACJA.md#41-pójdzie-natywnie--scena-w-kanale-natywnie-czy-przez-chromium) (in Polish).

## VizRS Suite

VizRS CG Artist is one of three applications in the VizRS suite that are **always kept compatible** with each other: [VizRS CG System](https://github.com/sdorpl/VizRS-CG-System) (graphics engine, Trio, `/output`), [VizRS CG Playout](https://github.com/sdorpl/VizRS-CG-Playout) (graphics and live slots on ErsatzTV channels and the channel panel over legacy ErsatzTV – formerly VizRS Live), and **VizRS CG Artist** (this repo; graphics and animation editor). Interfaces and compatibility rules: [DOKUMENTACJA §1](docs/DOKUMENTACJA.md#pakiet-vizrs--zgodność-aplikacji).

## Running

```bash
cargo build --release                      # Linux: libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libxdo-dev libssl-dev
npx @tauri-apps/cli@2 build               # packages: .deb, .rpm, AppImage, .msi, .exe, .dmg (.flatpak from the .deb: tools/flatpak.sh)
./target/release/vizrs-cg-artist           # local work, without a server
./target/release/vizrs-cg-artist connect   # select server first
./target/release/vizrs-cg-artist --connect https://cg.example.pl --token …   # remote server
./target/release/vizrs-cg-artist paczka.cgpack                               # package import
```

All options: `vizrs-cg-artist --help` and [DOKUMENTACJA §3](docs/DOKUMENTACJA.md#3-uruchamianie-i-opcje).

## Documentation

| Document | Audience |
|---|---|
| [Full documentation](docs/DOKUMENTACJA.md) | everyone – architecture, options, menus, bridge, user files, build |
| [Changelog](CHANGELOG.md) (in Polish) | everyone |
| [List of all documents](docs/README.md) (in Polish) | including work status and known gaps |
| Scene model, rendering, server, and Trio | [VizRS CG System](https://github.com/sdorpl/VizRS-CG-System) repo (`docs/DOKUMENTACJA.md`, in Polish) |

Developers and agents: [CLAUDE.md](CLAUDE.md) (in Polish) / [GEMINI.md](GEMINI.md) (in Polish) (rules, structure, tests, commits).

## License

MIT – [LICENSE](LICENSE). Third-party components (fonts, libraries, images): [THIRD-PARTY.md](THIRD-PARTY.md). Overview of the entire VizRS suite: [sdorpl/VizRS](https://github.com/sdorpl/VizRS).
