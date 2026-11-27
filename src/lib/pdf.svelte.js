// El documento abierto y cómo se está viendo. Leer y pintar lo hace Rust
// (src-tauri/src/lib.rs); aquí solo hay medidas y estado.
import { enTauri } from "./ajustes.svelte.js";

export const doc = $state({
  actual: null, // { id, nombre, ruta, titulo, paginas: [{ w, h, label }] }
  cargando: false,
  error: "",
});

export const vista = $state({
  zoom: 1, // 1 = 100 % (96 px por pulgada, como Acrobat)
  ajuste: "ancho", // ancho | pagina | null (zoom a mano)
  pagina: 0, // la que está en el centro de la pantalla
  irA: null, // { pagina } → el visor se mueve allí y lo vacía
});

export const ZOOM_MIN = 0.1;
export const ZOOM_MAX = 8;
const PASOS = [0.1, 0.25, 0.33, 0.5, 0.67, 0.75, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3, 4, 5, 6, 8];

async function invocar(cmd, args) {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke(cmd, args);
}

export async function abrir(ruta) {
  if (!enTauri || !ruta) return;
  doc.cargando = true;
  doc.error = "";
  try {
    const nuevo = await invocar("abrir", { ruta });
    if (doc.actual) invocar("cerrar", { id: doc.actual.id });
    vista.pagina = 0;
    vista.ajuste = "ancho";
    doc.actual = nuevo;
  } catch (e) {
    doc.error = String(e);
  } finally {
    doc.cargando = false;
  }
}

export async function pedirArchivo() {
  if (!enTauri) return;
  const { open } = await import("@tauri-apps/plugin-dialog");
  const ruta = await open({ multiple: false, filters: [{ name: "PDF", extensions: ["pdf"] }] });
  if (ruta) abrir(ruta);
}

export function cerrar() {
  if (!doc.actual) return;
  invocar("cerrar", { id: doc.actual.id });
  doc.actual = null;
}

/** Dirección de una página pintada a `escala` píxeles de pantalla por punto. */
export function urlPagina(id, i, escala) {
  return `http://pdf.localhost/${id}/${i}/${Math.round(escala * 1000)}`;
}

export function irA(pagina) {
  if (!doc.actual) return;
  const n = doc.actual.paginas.length;
  vista.irA = { pagina: Math.max(0, Math.min(n - 1, pagina)) };
}

export function ponerZoom(z) {
  vista.ajuste = null;
  vista.zoom = Math.max(ZOOM_MIN, Math.min(ZOOM_MAX, z));
}

export function zoomPaso(dir) {
  const z = vista.zoom;
  const sig = dir > 0 ? PASOS.find((p) => p > z + 0.001) : [...PASOS].reverse().find((p) => p < z - 0.001);
  ponerZoom(sig ?? z);
}
