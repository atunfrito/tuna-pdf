// Documentos abiertos (pestañas), cómo se ve cada uno y lo que se le hace.
// Leer, pintar y editar lo hace Rust con PDFium (src-tauri/src/motor.rs).
import { ajustes, enTauri, guardar as guardarAjustes } from "./ajustes.svelte.js";
import { t } from "./i18n.svelte.js";
import { avisar as toast } from "./avisos.svelte.js";

export const ZOOM_MIN = 0.1;
export const ZOOM_MAX = 16;
const PASOS = [0.1, 0.25, 0.33, 0.5, 0.67, 0.75, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3, 4, 5, 6, 8, 10, 12, 16];

export const doc = $state({
  pestanas: [],
  activa: -1,
  cargando: false,
  error: "",
  pideClave: null, // { ruta, mal } mientras se espera la contraseña
  herramienta: "seleccionar",
  organizar: false,
  buscar: false,
  leer: false,
});

/** La pestaña que se ve (o null). */
export const activa = () => doc.pestanas[doc.activa] ?? null;

export async function invocar(cmd, args) {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke(cmd, args);
}

/** Toast abajo a la derecha (lib/avisos.svelte.js, el de tuna-fonts). */
export const avisar = (titulo, tipo = "ok", texto = "") => toast(tipo, titulo, texto);
const fallo = (e) => toast("err", String(e));

function nuevaPestana(r) {
  return {
    id: r.id,
    nombre: r.nombre,
    ruta: r.ruta,
    titulo: r.titulo,
    paginas: r.paginas,
    marcadores: r.marcadores,
    rev: r.paginas.map(() => 0), // sube al editar una página: cambia su URL
    revDoc: 0, // sube al cambiar páginas de sitio
    textos: new Map(), // caché de texto por página (no reactiva)
    enlaces: new Map(),
    estado: { sucio: false, deshacer: false, rehacer: false },
    version: 0, // sube con cada cambio: los paneles vuelven a leer
    tachones: {}, // página → rectángulos pendientes de tachar de verdad
    medidas: [], // líneas y áreas medidas (solo en pantalla)
    vista: { zoom: 1, ajuste: "ancho", pagina: 0, modo: "continua", irA: null },
    seleccion: null, // { a: {p, i}, b: {p, i} } en índices de carácter
    busqueda: { q: "", mayus: false, entera: false, resultados: [], actual: -1, buscando: false },
  };
}

export async function abrir(ruta, clave = null) {
  if (!enTauri || !ruta) return;
  const ya = doc.pestanas.findIndex((p) => p.ruta.toLowerCase() === ruta.toLowerCase());
  if (ya >= 0) return void (doc.activa = ya);
  doc.cargando = true;
  doc.error = "";
  try {
    const r = await invocar("abrir", { ruta, clave });
    const p = nuevaPestana(r);
    const reciente = ajustes.recientes.find((x) => x.ruta === ruta);
    doc.pestanas.push(p);
    doc.activa = doc.pestanas.length - 1;
    doc.pideClave = null;
    if (reciente?.pagina) irA(reciente.pagina);
    apuntarReciente(p);
  } catch (e) {
    const m = String(e);
    if (m === "CLAVE") doc.pideClave = { ruta, mal: clave != null };
    else doc.error = m;
  } finally {
    doc.cargando = false;
  }
}

function apuntarReciente(p) {
  const r = ajustes.recientes.filter((x) => x.ruta !== p.ruta);
  r.unshift({ ruta: p.ruta, nombre: p.nombre, pagina: p.vista.pagina });
  ajustes.recientes = r.slice(0, 12);
  guardarAjustes();
}

/** Recuerda la página en la que se va (para volver a abrir por ahí). */
export function recordarPagina(p) {
  const r = ajustes.recientes.find((x) => x.ruta === p.ruta);
  if (r && r.pagina !== p.vista.pagina) {
    r.pagina = p.vista.pagina;
    guardarAjustes();
  }
}

export function quitarReciente(ruta) {
  ajustes.recientes = ajustes.recientes.filter((x) => x.ruta !== ruta);
  guardarAjustes();
}

export async function pedirArchivo() {
  if (!enTauri) return;
  const { open } = await import("@tauri-apps/plugin-dialog");
  const rutas = await open({ multiple: true, filters: [{ name: "PDF", extensions: ["pdf"] }] });
  for (const r of rutas ?? []) await abrir(r);
}

/** Cierra una pestaña; si tiene cambios, pregunta antes. Devuelve false si se cancela. */
export async function cerrar(i = doc.activa) {
  const p = doc.pestanas[i];
  if (!p) return true;
  if (p.estado.sucio) {
    const r = await preguntarGuardar(p);
    if (r === "cancelar") return false;
    if (r === "guardar" && !(await guardar(p))) return false;
  }
  recordarPagina(p);
  invocar("cerrar", { id: p.id });
  doc.pestanas.splice(i, 1);
  if (doc.activa >= doc.pestanas.length) doc.activa = doc.pestanas.length - 1;
  else if (i < doc.activa) doc.activa--;
  doc.organizar = false;
  return true;
}

async function preguntarGuardar(p) {
  const { message } = await import("@tauri-apps/plugin-dialog");
  const r = await message(t("¿Guardar los cambios de «{n}»?", { n: p.nombre }), {
    title: "tuna-read",
    kind: "warning",
    buttons: { yes: t("Guardar"), no: t("No guardar"), cancel: t("Cancelar") },
  });
  if (r === t("Guardar") || r === "Yes") return "guardar";
  if (r === t("No guardar") || r === "No") return "no";
  return "cancelar";
}

export async function guardar(p = activa(), como = false) {
  if (!p) return false;
  let ruta = p.ruta;
  if (como) {
    const { save } = await import("@tauri-apps/plugin-dialog");
    ruta = await save({ defaultPath: p.ruta, filters: [{ name: "PDF", extensions: ["pdf"] }] });
    if (!ruta) return false;
  }
  try {
    p.estado = await invocar("guardar", { id: p.id, ruta });
    if (ruta !== p.ruta) {
      p.ruta = ruta;
      p.nombre = ruta.split(/[\\/]/).pop();
      apuntarReciente(p);
    }
    avisar(t("Guardado"));
    return true;
  } catch (e) {
    fallo(e);
    return false;
  }
}

/** Dirección de una página pintada (`escala` = px de pantalla por punto). */
export function urlPagina(p, i, escala, trozo) {
  const base = `http://pdf.localhost/${p.id}/${p.revDoc * 1000 + p.rev[i]}/${i}/${Math.round(escala * 1000)}`;
  return trozo ? `${base}/${trozo.join("/")}` : base;
}

// ---- Edición -----------------------------------------------------------------

/** Una página ha cambiado: nueva imagen, texto y enlaces. */
function tocada(p, i) {
  p.rev[i]++;
  p.textos.delete(i);
  p.enlaces.delete(i);
}

/** Todas cambian (orden, número de páginas o deshacer). */
function todasNuevas(p, paginas) {
  if (paginas) {
    p.paginas = paginas;
    p.rev = paginas.map(() => 0);
  }
  p.revDoc++;
  p.textos.clear();
  p.enlaces.clear();
  p.seleccion = null;
  p.busqueda.resultados = [];
  p.busqueda.actual = -1;
  if (p.vista.pagina >= p.paginas.length) p.vista.pagina = p.paginas.length - 1;
}

export async function anotar(p, i, a) {
  try {
    p.estado = await invocar("anotar", { id: p.id, p: i, a });
    tocada(p, i);
  } catch (e) {
    fallo(e);
  }
}

export async function borrarAnotacion(p, i, x, y) {
  try {
    if (await invocar("borrar_anotacion", { id: p.id, p: i, x, y })) {
      tocada(p, i);
      p.estado = await invocar("estado_doc", { id: p.id });
    }
  } catch (e) {
    fallo(e);
  }
}

export async function opPaginas(p, op) {
  try {
    const r = await invocar("paginas_op", { id: p.id, op });
    p.estado = r.estado;
    todasNuevas(p, r.paginas);
    return true;
  } catch (e) {
    fallo(e);
    return false;
  }
}

export async function deshacer(p = activa(), rehacer = false) {
  if (!p || !(rehacer ? p.estado.rehacer : p.estado.deshacer)) return;
  const r = await invocar("deshacer", { id: p.id, rehacer });
  p.estado = r.estado;
  if (r.paginas) todasNuevas(p, r.paginas);
}

// ---- Texto, enlaces y búsqueda -----------------------------------------------

/** Texto de una página: { t: string, r: Float32Array (4 por carácter) }. */
export async function textoDe(p, i) {
  if (!p.textos.has(i)) {
    p.textos.set(
      i,
      invocar("texto", { id: p.id, p: i }).then((x) => ({ t: [...x.t], r: Float32Array.from(x.r) })),
    );
  }
  return p.textos.get(i);
}

export async function enlacesDe(p, i) {
  if (!p.enlaces.has(i)) p.enlaces.set(i, invocar("enlaces", { id: p.id, p: i }).catch(() => []));
  return p.enlaces.get(i);
}

export async function buscar(p) {
  const b = p.busqueda;
  const q = b.q.trim();
  b.resultados = [];
  b.actual = -1;
  if (!q) return;
  b.buscando = true;
  try {
    const r = await invocar("buscar", { id: p.id, q, mayus: b.mayus, entera: b.entera });
    if (q !== b.q.trim()) return;
    b.resultados = r.map(([pagina, rects]) => ({ pagina, rects }));
    // Empieza por el primero desde la página actual.
    const k = b.resultados.findIndex((x) => x.pagina >= p.vista.pagina);
    if (b.resultados.length) irResultado(p, k < 0 ? 0 : k);
  } finally {
    b.buscando = false;
  }
}

export function irResultado(p, k) {
  const b = p.busqueda;
  const n = b.resultados.length;
  if (!n) return;
  b.actual = ((k % n) + n) % n;
  const r = b.resultados[b.actual];
  p.vista.irA = { pagina: r.pagina, y: r.rects[0][1], suave: true };
}

// ---- Vista -------------------------------------------------------------------

export function irA(pagina, y) {
  const p = activa();
  if (!p) return;
  p.vista.irA = { pagina: Math.max(0, Math.min(p.paginas.length - 1, pagina)), y };
}

export function ponerZoom(z) {
  const p = activa();
  if (!p) return;
  p.vista.ajuste = null;
  p.vista.zoom = Math.max(ZOOM_MIN, Math.min(ZOOM_MAX, z));
}

export function zoomPaso(dir) {
  const p = activa();
  if (!p) return;
  const z = p.vista.zoom;
  const sig = dir > 0 ? PASOS.find((x) => x > z + 0.001) : [...PASOS].reverse().find((x) => x < z - 0.001);
  ponerZoom(sig ?? z);
}

export async function propiedades(p) {
  const [props, archivo] = await Promise.all([invocar("propiedades", { id: p.id }), invocar("info_archivo", { ruta: p.ruta })]);
  return { props: Object.fromEntries(props), archivo };
}

export async function unirPdfs() {
  const { open, save } = await import("@tauri-apps/plugin-dialog");
  const rutas = await open({ multiple: true, filters: [{ name: "PDF", extensions: ["pdf"] }] });
  if (!rutas?.length) return;
  const destino = await save({ defaultPath: rutas[0].replace(/\.pdf$/i, " (unido).pdf"), filters: [{ name: "PDF", extensions: ["pdf"] }] });
  if (!destino) return;
  try {
    await invocar("unir", { rutas, destino });
    abrir(destino);
  } catch (e) {
    fallo(e);
  }
}

// ---- Funciones avanzadas (src-tauri/src/comandos.rs) ----------------------------

/** Tras un cambio hecho con lopdf: páginas, marcadores y título nuevos. */
function aplicarDoc(p, r) {
  p.marcadores = r.doc.marcadores;
  p.titulo = r.doc.titulo;
  todasNuevas(p, r.doc.paginas);
  ponerEstado(p, r.estado);
}

function ponerEstado(p, e) {
  p.estado = { sucio: e.sucio, deshacer: e.deshacer, rehacer: e.rehacer };
  if (e.paginas) todasNuevas(p, e.paginas);
}

/** Llama a un comando que cambia el documento; los errores salen como aviso. */
export async function cambiar(p, cmd, args = {}, { todas = false, pagina = null } = {}) {
  try {
    const r = await invocar(cmd, { id: p.id, ...args });
    if (r?.doc) aplicarDoc(p, r);
    else if (r?.estado) ponerEstado(p, r.estado);
    else if (r && "sucio" in r) ponerEstado(p, r);
    if (pagina != null) tocada(p, pagina);
    if (todas) todasNuevas(p);
    p.version = (p.version ?? 0) + 1; // para que los paneles se refresquen
    return r ?? true;
  } catch (e) {
    fallo(e);
    return null;
  }
}

export const marcarTocada = tocada;
export const marcarTodas = todasNuevas;

/** Elegir una carpeta. */
export async function pedirCarpeta() {
  const { open } = await import("@tauri-apps/plugin-dialog");
  return open({ directory: true });
}

export async function pedirGuardar(nombre, ext = "pdf", desc = "PDF") {
  const { save } = await import("@tauri-apps/plugin-dialog");
  return save({ defaultPath: nombre, filters: [{ name: desc, extensions: [ext] }] });
}

export const tamTexto = (b) => (b > 1 << 20 ? `${(b / (1 << 20)).toFixed(1)} MB` : `${Math.max(1, Math.round(b / 1024))} KB`);
