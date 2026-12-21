# tuna-pdf

Lector y editor de PDF para Windows, rápido y sin cuentas ni nube. Parte de la familia tuna-* de [AtunFrito](https://atunfrito.es).

- **Leer:** pestañas, scroll continuo o a dos páginas, zoom nítido, marcadores, miniaturas, búsqueda, modo lectura, presentación y colores de lectura.
- **Anotar:** resaltar, subrayar, tachar, notas, texto, dibujo, formas, goma y tu firma; mover lo que ya está puesto.
- **Organizar:** girar, borrar, mover, insertar, extraer, dividir y combinar páginas y archivos.
- **Formularios, OCR y tachado seguro** (borra de verdad lo tapado).
- **Proteger y firmar:** contraseñas AES-256 y firma digital con los certificados de Windows (FNMT, DNIe…).
- **Exportar y comprimir**, comparar dos PDF y medir en planos.

Motor de PDF: [PDFium](https://pdfium.googlesource.com/pdfium/) (el de Chrome). Interfaz: Tauri 2 + Svelte 5, con el diseño de [tuna-fonts](https://github.com/atunfrito/tuna-fonts).

## Compilar

```sh
npm install
npm run instalador      # instalador NSIS en src-tauri/target/release/bundle/nsis
```

Pruebas del motor con un PDF real:

```sh
cd src-tauri
TUNA_PDF=ruta/a/un.pdf cargo test -- --nocapture
```

¿Te gusta? Puedes invitarme a un café en [Ko-fi](https://ko-fi.com/atunfrito).

## Licencia

MIT. Las piezas de terceros y sus licencias están en [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
