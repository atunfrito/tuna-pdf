import { mount } from "svelte";
// Las fuentes de la interfaz van dentro de la app: nada se pide fuera al arrancar.
import "@fontsource/archivo/latin-400.css";
import "@fontsource/archivo/latin-500.css";
import "@fontsource/archivo/latin-600.css";
import "@fontsource/archivo/latin-700.css";
import "@fontsource/jetbrains-mono/latin-400.css";
import "@fontsource/gochi-hand/latin-400.css";
import "./app.css";
import { iniciarAyudas } from "./lib/ayudas.js";
import App from "./App.svelte";

// Que parezca una app y no una web: sin menú del navegador ni recargas.
document.addEventListener("contextmenu", (e) => {
  if (!e.target.closest("input, textarea")) e.preventDefault();
});
if (import.meta.env.PROD) {
  document.addEventListener("keydown", (e) => {
    const k = e.key.toLowerCase();
    if (k === "f5" || k === "f7" || (e.ctrlKey && ["r", "p", "g", "u", "j"].includes(k))) e.preventDefault();
  });
}

// Al arrancar, sin animaciones de entrada: la ventana sale ya puesta (App.svelte).
document.documentElement.classList.add("arrancando");
iniciarAyudas();
mount(App, { target: document.getElementById("app") });
