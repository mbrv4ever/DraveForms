# DraveForms

Een PDF-lezer die **formulieren invult**: tekstvakken, keuzelijsten, vinkjes en rondjes. Ook formulieren die normaal alleen in Adobe werken, zoals veel D&D-character-sheets. Je kunt er ook tekst, markeringen, tekeningen (een paraaf) en afbeeldingen aan een PDF toevoegen. Lokaal en offline. Onderdeel van de Dravenlock-reeks.

![DraveForms](snelgids/hoofd.png)

*Categorie: Tools en kantoor · versie 1.0.1 · nu in Rust met pdf.js: 4,3 MB in plaats van 55 MB*

## 🎬 Uitlegvideo

[![Uitlegvideo DraveForms](https://dravenlock.nl/video/DraveForms.jpg)](https://dravenlock.nl/video/DraveForms.mp4)

[▶ Bekijk de uitlegvideo](https://dravenlock.nl/video/DraveForms.mp4) (Nederlands, over versie 0.8)

## ⬇️ Downloaden (Windows, niets installeren)

### [👉 Download DraveForms 1.0.1](https://github.com/mbrv4ever/DraveForms/releases/latest)

1. Download het **.zip**-bestand en pak het uit (rechtsklik → **Alles uitpakken...**).
2. Laat **DraveForms.exe** en **WebView2Loader.dll** samen in de map staan.
3. Dubbelklik op **DraveForms.exe**, of sleep een PDF op het icoon.

> Zie je een blauw scherm "Windows heeft uw pc beschermd"? Klik op **Meer informatie** → **Toch uitvoeren**.

## Wat kan het?

- **Invullen**: tekstvakken, keuzelijsten (ook met export/weergave-paren), vinkjes en rondjes. Invulvelden zijn lichtblauw.
- **T Tekst** toevoegen met grootte en kleur; slepen en bewerken.
- **🖍 Markeren**, **✍ Tekenen** (bijvoorbeeld een paraaf) en **🖼 Afbeelding** plaatsen.
- **🖨 Afdrukken** met alles wat je invulde en toevoegde.
- **Opslaan** of **Opslaan als**, met een bevestiging die laat zien waar het bestand staat. Alles staat in de PDF zelf, dus ook zichtbaar in andere lezers.
- Melding bij Adobe-XFA-formulieren. Alle pagina's onder elkaar, zoomen, Nederlands en Engels. Draagbaar.

Snelgids: [Nederlands](DraveForms-Snelgids.pdf) · [English](DraveForms-QuickGuide.pdf)

## Vanaf de broncode

Rust (stable), met WebView2 (via `wry`/`tao`) en **pdf.js 4.10.38** (Mozilla, Apache-2.0, zie [LICENSE-pdfjs.txt](LICENSE-pdfjs.txt)). Het scherm staat in `src/forms.html`. Pak `web_pdfjs-4.10.38.zip` uit in de projectmap (geeft `web/`), bouw met `cargo build --release --target x86_64-pc-windows-gnu` en zet `WebView2Loader.dll` (uit `webview2-com-sys`) naast de exe.

## Licentie

Vrije software onder de **GNU GPL v3.0** (zie [LICENSE](LICENSE)). pdf.js valt onder de Apache-licentie 2.0. Gemaakt door **Dravenlock** (Roger & Claudio). Donaties welkom, nooit verplicht.
