// Actualizar la propia app con tauri-plugin-updater. Solo se instalan paquetes
// firmados con la clave cuya parte pública está en tauri.conf.json.
//
// Es lo único que tuna-pdf consulta en internet (latest.json de la última release
// en GitHub), y solo si «Buscar actualizaciones» está activado o al pulsar «Buscar ahora».
import { ajustes, enTauri } from "./ajustes.svelte.js";
import { doc, invocar } from "./pdf.svelte.js";

// estado: idle | buscando | nada | disponible | bajando | instalando | error
// sinGuardar: el instalador cierra la app, así que con cambios sin guardar no se instala.
export const nueva = $state({ estado: "idle", version: "", bajado: 0, total: 0, error: "", portable: false, cerrado: false, sinGuardar: false });

let pendiente = null;
let descargada = false;

const haySinGuardar = () => doc.pestanas.some((p) => p.estado.sucio);

export async function buscarApp(aMano = false) {
  if (!enTauri || ["buscando", "bajando", "instalando"].includes(nueva.estado)) return;
  nueva.estado = "buscando";
  nueva.error = "";
  try {
    const { check } = await import("@tauri-apps/plugin-updater");
    nueva.portable = await invocar("es_portable");
    pendiente = await check({ timeout: 15000 });
    descargada = false;
    if (pendiente) {
      nueva.version = pendiente.version;
      nueva.estado = "disponible";
      nueva.cerrado = false;
    } else nueva.estado = aMano ? "nada" : "idle";
  } catch (e) {
    // Sin internet: al abrir no se molesta a nadie.
    nueva.error = String(e);
    nueva.estado = aMano ? "error" : "idle";
  }
}

export async function instalarApp() {
  // La portable no tiene instalador al lado: se baja a mano de la release.
  if (nueva.portable) return invocar("abrir_url", { url: "https://github.com/atunfrito/tuna-pdf/releases/latest" });
  if (!pendiente || nueva.estado === "bajando" || nueva.estado === "instalando") return;
  if ((nueva.sinGuardar = haySinGuardar())) return;
  try {
    if (!descargada) {
      nueva.estado = "bajando";
      nueva.bajado = nueva.total = 0;
      await pendiente.download((e) => {
        if (e.event === "Started") nueva.total = e.data.contentLength ?? 0;
        else if (e.event === "Progress") nueva.bajado += e.data.chunkLength;
      });
      descargada = true;
      // Mientras bajaba se ha podido editar algo.
      if ((nueva.sinGuardar = haySinGuardar())) return void (nueva.estado = "disponible");
    }
    nueva.estado = "instalando";
    // En Windows esto cierra la app, y el instalador la vuelve a abrir.
    await pendiente.install();
  } catch (e) {
    nueva.error = String(e);
    nueva.estado = "error";
  }
}

export function iniciarActualizador() {
  // Un poco después de abrir, para no competir con el PDF.
  if (enTauri && ajustes.buscarActualizaciones) setTimeout(() => buscarApp(false), 3000);
}
