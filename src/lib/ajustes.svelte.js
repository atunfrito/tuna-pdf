// Ajustes que se recuerdan entre sesiones (tauri-plugin-store, ajustes.json).
// El tema del primer fotograma lo pone Rust (window.__TEMA_INICIAL__) para que
// no haya destello al abrir; aquí solo se guarda lo que cambia el usuario.

export const enTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export const ajustes = $state({
  tema: window.__TEMA_INICIAL__ ?? "light",
  lateral: true,
  fondo: "puntos", // puntos | cuadricula | liso
});

let store = null;
let cargado = false;

export async function cargarAjustes() {
  document.documentElement.dataset.theme = ajustes.tema;
  if (!enTauri) return;
  const { LazyStore } = await import("@tauri-apps/plugin-store");
  store = new LazyStore("ajustes.json");
  const guardados = await store.get("ajustes");
  if (guardados) Object.assign(ajustes, guardados, { tema: ajustes.tema });
  cargado = true;
}

export function guardar() {
  if (!store || !cargado) return;
  store.set("ajustes", $state.snapshot(ajustes)).then(() => store.save());
}

export async function cambiarTema() {
  const tema = ajustes.tema === "dark" ? "light" : "dark";
  ajustes.tema = tema;
  guardar();
  const html = document.documentElement;
  const poner = () => (html.dataset.theme = tema);
  // Fundido de toda la ventana, como en tuna-fonts.
  if (document.startViewTransition && !matchMedia("(prefers-reduced-motion: reduce)").matches) {
    html.classList.add("cambiando-tema");
    await document.startViewTransition(poner).finished.catch(() => {});
    html.classList.remove("cambiando-tema");
  } else poner();
  if (enTauri) {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    getCurrentWindow().setBackgroundColor(tema === "dark" ? [0x19, 0x18, 0x16, 255] : [0xf7, 0xf6, 0xf3, 255]);
  }
}
