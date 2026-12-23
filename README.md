<div align="center">

<img src="src/assets/logo.svg" width="88" alt="">

# tuna-pdf

**A PDF reader and editor for Windows 10 and 11.**
Read, annotate, organize, fill in, protect and sign your PDFs. No accounts, no ads, nothing uploaded anywhere.

[Website](https://atunfrito.es/tuna-pdf/) · [Web en español](https://atunfrito.es/tuna-pdf/es/) · [Download](https://github.com/atunfrito/tuna-pdf/releases/latest) · [English](#what-it-does) · [Español](#en-español)

<sub>Free and open source. If you like it, a star on GitHub helps more people find it. · Gratis y de código abierto. Si te gusta, una estrella en GitHub ayuda a que la encuentre más gente.</sub>

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/visor-dark.png">
  <img src="docs/visor-light.png" alt="tuna-pdf with a PDF open: tools on the left, a highlighted line, an underline, a note and a box on the page, and the comments panel on the right">
</picture>

## What it does

- **Read comfortably**: tabs for several PDFs, continuous scroll or two pages side by side, sharp zoom at any size, thumbnails, bookmarks, presentation mode and reading colours (sepia, night, grey) that only change the screen, never the file.
- **Annotate**: highlight, underline, strike out, sticky notes, free text, drawing, shapes and an eraser. Anything already on the page can be moved, and every comment shows up in a side panel where you can write on it.
- **Your signature**: draw it once, and place it on any page with one click.
- **Organize pages**: rotate, delete, reorder by dragging, insert blank pages or another PDF, extract pages to a new file, split and merge files, and add page numbers.
- **Fill in forms**: text boxes, checkboxes and lists, saved inside the PDF.
- **Secure redaction**: what you black out is really removed from the file, not just covered.
- **Protect**: password with AES-256 encryption, and a **digital signature** with the certificates you already have in Windows (FNMT, DNIe…).
- **OCR** with the text recognition built into Windows, so scanned pages can be searched and copied.
- **Search** the whole document, case-sensitive or whole words, with every match marked on the page.
- **Export and compress**: pages to images, text out of the PDF, and lighter files.
- **Compare** two PDFs and **measure** distances and areas on plans.
- **Print** with its own dialog: printer, pages, copies, colour or black and white, with a preview.
- **Ctrl K** finds any tool or action by name.
- Light and dark theme, Spanish and English, keyboard shortcuts for almost everything.
- **Updates itself**: when there's a new version it tells you, and one click installs it. Only packages signed with the project's key are accepted.
- **Default app for PDFs**: it registers with Windows so you can pick it in *Settings → Apps → Default apps* (the app has a button that takes you there).

### Light or dark

<img src="docs/tema.gif" alt="Switching between the light and dark theme: the new theme spreads in a circle from the button">

### More screenshots

| | |
|---|---|
| <img src="docs/inicio-light.png" alt="Home screen with recommended tools and recent files"> | <img src="docs/organizar.png" alt="Organize pages: six page thumbnails and a bar with rotate, delete, blank page, insert, extract and numbering"> |
| **Home** — recommended tools and recent files | **Organize pages** — drag to reorder, rotate, delete, insert, extract |
| <img src="docs/buscar.png" alt="Search bar with “atún” typed and its 17 matches marked in yellow on the page"> | <img src="docs/imprimir.png" alt="Print dialog with a preview of the page, printer, pages, copies and colour"> |
| **Search** — every match marked, case and whole word options | **Print** — its own dialog, with a preview |
| <img src="docs/ajustes.png" alt="Settings window: theme, language, background, reading colours, default PDF app, saved signature and recent files"> | <img src="docs/inicio-dark.png" alt="The home screen in the dark theme"> |
| **Settings** — theme, language, reading colours, default app | **Dark theme** |

The PDF in the screenshots is a sample made for this repository: [`docs/muestra/guia-del-atun.pdf`](docs/muestra/guia-del-atun.pdf).

## Privacy

Everything happens on your computer. No telemetry, no account, no cloud. The only thing that goes online is **one request to GitHub on startup** to see if there's a new version. Nothing is sent about you or your files, and you can turn it off in *Settings → Check for updates*.

- Links inside a PDF never open by themselves: the app asks first and shows you where they go.
- Your signature and settings stay in `%APPDATA%\es.atunfrito.tunapdf`.
- Digital signatures use Windows' own certificate store: tuna-pdf never sees your private key.

## Install

Download `tuna-pdf_x.y.z_x64-setup.exe` from the [latest release](https://github.com/atunfrito/tuna-pdf/releases/latest) and run it. It installs for your user only, in `%LOCALAPPDATA%\tuna-pdf`, and doesn't ask for admin rights.

There's also a portable `.zip`: unzip it and run `tuna-pdf.exe` (keep `pdfium.dll` next to it). The portable copy tells you about new versions, but you download them yourself.

Coming from 0.1.0? It doesn't have the updater yet: run the new installer once, your settings stay.

The installer isn't code-signed, so Windows SmartScreen may warn you the first time: click **More info → Run anyway**. Every release is built by GitHub Actions straight from the tagged source ([`release.yml`](.github/workflows/release.yml)), and the SHA-256 of each file is listed in the release notes.

**Stay in the loop:** *Watch → Custom → Releases* on this repository to get an email for each new version.
**Found a bug?** [Open an issue](https://github.com/atunfrito/tuna-pdf/issues/new) — English or Spanish.
**Like it?** tuna-pdf is free and will stay that way. If it saves you time, you can [buy me a coffee on Ko-fi](https://ko-fi.com/atunfrito).

### Build it yourself

You need [Node 22+](https://nodejs.org), [Rust](https://rustup.rs) stable and the WebView2 runtime (already included in Windows 11).

```bash
git clone https://github.com/atunfrito/tuna-pdf
cd tuna-pdf
npm install
npm run instalador
```

The installer ends up in `src-tauri/target/release/bundle/nsis/`. The PDFium library it needs is already in `src-tauri/pdfium/`.

Other commands:

```bash
npm run dev     # run in development, with hot reload
npm run build   # just tuna-pdf.exe, in src-tauri/target/release
cd src-tauri && TUNA_PDF=path/to/a.pdf cargo test -- --nocapture
```

The tests open a real PDF and go through metadata, bookmarks, comments, OCR, secure redaction, attachments, splitting, export, compression, passwords and the digital signature.

## How it's built

[Tauri 2](https://tauri.app) with a Rust backend and a [Svelte 5](https://svelte.dev) interface. Pages are drawn by [PDFium](https://pdfium.googlesource.com/pdfium/), the same PDF engine Chrome uses.

| Where | What |
|---|---|
| `src/` | Interface. `App.svelte` is the layout; the panels and tools live in `src/componentes/`. English texts in `src/lib/i18n.svelte.js`. |
| `src-tauri/src/motor.rs` | The PDF engine: opens documents, draws pages and tiles, text, search, annotations and forms. |
| `src-tauri/src/motor/mas.rs` | Pages, merging, splitting, export, redaction and compression. |
| `src-tauri/src/extras.rs` | What PDFium can't do, with [lopdf](https://github.com/J-F-Liu/lopdf): metadata, bookmarks, page labels, layers, AES-256 and the digital signature. |
| `src-tauri/src/win.rs` | Windows: OCR, certificate picker and signing. |
| `src-tauri/src/imprimir.rs` | Printing. |
| `src-tauri/src/asociar.rs` | Registers tuna-pdf as a PDF app in Windows. |

## License

[MIT](LICENSE). PDFium, the fonts and the other third-party pieces keep their own licenses; see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

---

## En español

**Lector y editor de PDF para Windows 10 y 11.** Lee, anota, organiza, rellena, protege y firma tus PDF. Sin cuentas, sin anuncios y sin subir nada a ningún sitio.

<img src="docs/inicio-light.png" alt="Pantalla de inicio de tuna-pdf con las herramientas recomendadas y los archivos recientes">

- **Leer a gusto**: pestañas, scroll continuo o dos páginas lado a lado, zoom nítido, miniaturas, marcadores, modo presentación y colores de lectura (sepia, noche, gris) que solo cambian la pantalla, nunca el archivo.
- **Anotar**: resaltar, subrayar, tachar, notas, texto, dibujo, formas y goma. Lo que ya está puesto se puede mover, y cada comentario sale en un panel lateral donde puedes escribirle.
- **Tu firma**: la dibujas una vez y la pones en cualquier página con un clic.
- **Organizar páginas**: girar, borrar, ordenar arrastrando, insertar páginas en blanco u otro PDF, extraer páginas a un archivo nuevo, dividir y combinar archivos, y numerar páginas.
- **Rellenar formularios**, guardados dentro del PDF.
- **Tachado seguro**: lo que tapas se borra de verdad del archivo.
- **Proteger**: contraseña con cifrado AES-256 y **firma digital** con los certificados que ya tienes en Windows (FNMT, DNIe…).
- **OCR** con el reconocimiento de texto de Windows, para buscar y copiar en páginas escaneadas.
- **Buscar** en todo el documento, con cada coincidencia marcada en la página.
- **Exportar y comprimir**, **comparar** dos PDF y **medir** en planos.
- **Imprimir** con su propio diálogo y vista previa.
- **Ctrl K** encuentra cualquier herramienta o acción por su nombre.
- Tema claro y oscuro, español e inglés, y atajos de teclado para casi todo.
- **Se actualiza sola**: avisa de la versión nueva y se instala con un clic. Solo acepta paquetes firmados con la clave del proyecto.
- **App predeterminada para PDF**: se registra en Windows para que puedas elegirla en *Configuración → Aplicaciones → Aplicaciones predeterminadas* (en ajustes hay un botón que te lleva).

Todo pasa en tu equipo. Lo único que sale a internet es una consulta a GitHub al abrir para ver si hay versión nueva, y se puede desactivar en ajustes. Los enlaces de un PDF no se abren solos, primero te pregunta. La firma digital usa el almacén de certificados de Windows y la app nunca ve tu clave privada.

Para instalarla, baja `tuna-pdf_x.y.z_x64-setup.exe` de la [última versión](https://github.com/atunfrito/tuna-pdf/releases/latest) y ábrelo. Se instala solo para tu usuario, en `%LOCALAPPDATA%\tuna-pdf`, sin pedir permisos. Si SmartScreen avisa: **Más información → Ejecutar de todas formas**. También hay un `.zip` portable.

Para compilarla tú hace falta Node 22+, Rust y WebView2:

```bash
npm install
npm run instalador
```

El instalador queda en `src-tauri/target/release/bundle/nsis/`.

¿Te gusta? Puedes invitarme a un café en [Ko-fi](https://ko-fi.com/atunfrito).
