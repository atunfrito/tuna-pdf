// Ajustes que se recuerdan entre sesiones (tauri-plugin-store, ajustes.json).
// El tema y el idioma del primer fotograma los pone Rust (window.__INICIO__).

export const enTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
const inicio = window.__INICIO__ ?? {};

export const ajustes = $state({
  tema: inicio.tema ?? "light",
  idioma: inicio.idioma ?? "es",
  panelIzq: true, // panel de herramientas (izquierda)
  modo: "todas", // todas | leer | editar | convertir | firmar
  panel: null, // panel de la derecha: comentarios | marcadores | miniaturas | archivo
  fondo: "puntos", // puntos | cuadricula | liso
  herramientas: true,
  color: "#f5c518",
  // Cada herramienta recuerda su color.
  colores: { resaltar: "#f5c518", subrayar: "#c8102e", tachar: "#c8102e", nota: "#f5c518", texto: "#1b1a19", dibujar: "#c8102e", forma: "#c8102e" },
  impresora: null,
  imprimirGris: false,
  grosor: 2,
  forma: "rect",
  escala: 1, // escala de los planos al medir (1:N)
  lectura: "normal", // colores de lectura: normal | sepia | noche | gris
  firma: null, // trazos normalizados (0..1) de la firma guardada
  recientes: [], // [{ ruta, nombre, pagina }]
});

export const fallo = inicio.fallo ?? null;

let store = null;

export async function cargarAjustes() {
  document.documentElement.dataset.theme = ajustes.tema;
  if (!enTauri) return;
  const { LazyStore } = await import("@tauri-apps/plugin-store");
  store = new LazyStore("ajustes.json");
  const guardados = await store.get("ajustes");
  if (guardados) Object.assign(ajustes, guardados, { tema: ajustes.tema });
  document.documentElement.lang = ajustes.idioma;
}

let espera;
export function guardar() {
  if (!store) return;
  clearTimeout(espera);
  espera = setTimeout(() => store.set("ajustes", $state.snapshot(ajustes)).then(() => store.save()), 300);
}

// Dónde se ha pulsado por última vez: de ahí sale el círculo del cambio de tema.
let ultimoPunto = { x: typeof innerWidth === "number" ? innerWidth - 120 : 0, y: 22 };
if (typeof window !== "undefined") addEventListener("pointerdown", (e) => (ultimoPunto = { x: e.clientX, y: e.clientY }), true);

export async function ponerTema(tema) {
  if (tema === ajustes.tema) return;
  ajustes.tema = tema;
  guardar();
  const html = document.documentElement;
  const poner = () => (html.dataset.theme = tema);
  // El tema nuevo se abre en círculo desde donde se ha pulsado (View Transitions).
  if (document.startViewTransition && !matchMedia("(prefers-reduced-motion: reduce)").matches) {
    html.classList.add("cambiando-tema");
    const tr = document.startViewTransition(poner);
    try {
      await tr.ready;
      const { x, y } = ultimoPunto;
      const r = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
      html.animate(
        { clipPath: [`circle(0px at ${x}px ${y}px)`, `circle(${r}px at ${x}px ${y}px)`] },
        { duration: 520, easing: "cubic-bezier(0.4, 0, 0.2, 1)", pseudoElement: "::view-transition-new(root)" },
      );
      await tr.finished;
    } catch {}
    html.classList.remove("cambiando-tema");
  } else poner();
  if (enTauri) {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    getCurrentWindow().setBackgroundColor(tema === "dark" ? [0x19, 0x18, 0x16, 255] : [0xf7, 0xf6, 0xf3, 255]);
  }
}

export const cambiarTema = () => ponerTema(ajustes.tema === "dark" ? "light" : "dark");

export function ponerIdioma(i) {
  ajustes.idioma = i;
  document.documentElement.lang = i;
  guardar();
}

/** El color con el que pinta una herramienta. */
export const colorDe = (herramienta) => ajustes.colores?.[herramienta] ?? ajustes.color ?? "#c8102e";
