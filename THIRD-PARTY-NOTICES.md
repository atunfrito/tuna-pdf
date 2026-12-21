# Avisos de terceros

tuna-pdf usa estas piezas de otros proyectos, cada una con su licencia:

| Componente | Para qué | Licencia |
|---|---|---|
| [PDFium](https://pdfium.googlesource.com/pdfium/) (binarios de [bblanchon/pdfium-binaries](https://github.com/bblanchon/pdfium-binaries), chromium/8125) | Leer, pintar y editar PDF | BSD-3-Clause (ver `src-tauri/pdfium/LICENSE` y `src-tauri/pdfium/licenses/`) |
| [pdfium-render](https://crates.io/crates/pdfium-render) | Enlace de Rust con PDFium | MIT o Apache-2.0 |
| [lopdf](https://crates.io/crates/lopdf) | Metadatos, marcadores, etiquetas, capas, cifrado, comprimir, firma | MIT |
| [image](https://crates.io/crates/image) | Imágenes (exportar, comprimir, tachado seguro) | MIT o Apache-2.0 |
| [Tauri](https://tauri.app) | Ventana y empaquetado | MIT o Apache-2.0 |
| [Svelte](https://svelte.dev) | Interfaz | MIT |
| [Lucide](https://lucide.dev) | Iconos | ISC |
| Archivo, Gochi Hand, JetBrains Mono ([Fontsource](https://fontsource.org)) | Tipografías de la interfaz | SIL Open Font License 1.1 |

El OCR usa el reconocimiento de texto que trae Windows (Windows.Media.Ocr) y la firma digital, los certificados instalados en Windows.
