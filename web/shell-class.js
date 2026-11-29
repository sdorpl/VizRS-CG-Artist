// W oknie Artist klasy `native` i `os-<system>` na <html> przed pierwszym rysowaniem;
// osobny plik, bo CSP strony nie wpuszcza skryptów inline.
if (window.__vizrsShell) document.documentElement.classList.add('native', 'os-' + (window.__vizrsShell.os || 'linux'));
