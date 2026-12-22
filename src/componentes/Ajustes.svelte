<script>
  // Ajustes con tres pestañas, como en tuna-fonts: ajustes · atajos · acerca de.
  import { SlidersHorizontal, Keyboard, Info, X, Sun, Moon, ArrowUpRight } from "@lucide/svelte";
  import Segmentado from "./Segmentado.svelte";
  import { ajustes, enTauri, guardar, ponerTema, ponerIdioma } from "../lib/ajustes.svelte.js";
  import { invocar } from "../lib/pdf.svelte.js";
  import { t } from "../lib/i18n.svelte.js";
  import { nueva, buscarApp } from "../lib/actualizador.svelte.js";
  import logo from "../assets/logo.svg";

  let { oncerrar, pestana = $bindable("ajustes") } = $props();

  const PESTANAS = $derived([
    { id: "ajustes", texto: t("Ajustes"), icono: SlidersHorizontal },
    { id: "atajos", texto: t("Atajos"), icono: Keyboard },
    { id: "acerca", texto: t("Acerca de"), icono: Info },
  ]);
  const poner = (k, v) => ((ajustes[k] = v), guardar());

  let version = $state("");
  if (enTauri) import("@tauri-apps/api/app").then((m) => m.getVersion()).then((v) => (version = v));

  // App predeterminada para PDF: se vuelve a mirar al volver a la ventana (desde Configuración).
  let pred = $state(null);
  const mirar = () => invocar("predeterminada").then((r) => (pred = r)).catch(() => {});
  mirar();

  const filas = $derived([
    { eti: t("Tema"), pista: t("Claro u oscuro; la página siempre es blanca."), opciones: [{ valor: "light", icono: Sun, titulo: t("Claro") }, { valor: "dark", icono: Moon, titulo: t("Oscuro") }], valor: ajustes.tema, elegir: ponerTema, ancho: 40 },
    { eti: t("Idioma"), opciones: [{ valor: "es", etiqueta: "Español" }, { valor: "en", etiqueta: "English" }], valor: ajustes.idioma, elegir: ponerIdioma },
    { eti: t("Fondo"), pista: t("Lo que se ve alrededor de las páginas."), opciones: [{ valor: "puntos", etiqueta: t("Puntos") }, { valor: "cuadricula", etiqueta: t("Cuadrícula") }, { valor: "liso", etiqueta: t("Liso") }], valor: ajustes.fondo, elegir: (v) => poner("fondo", v) },
    { eti: t("Colores de lectura"), pista: t("Solo en pantalla: el documento no cambia."), opciones: [{ valor: "normal", etiqueta: t("Normal") }, { valor: "sepia", etiqueta: t("Sepia") }, { valor: "noche", etiqueta: t("Noche") }, { valor: "gris", etiqueta: t("Gris") }], valor: ajustes.lectura, elegir: (v) => poner("lectura", v) },
  ]);

  const ATAJOS = $derived([
    [["Ctrl", "O"], t("Abrir PDF")],
    [["Ctrl", "S"], t("Guardar")],
    [["Ctrl", "Shift", "S"], t("Guardar como")],
    [["Ctrl", "P"], t("Imprimir")],
    [["Ctrl", "F"], t("Buscar en el documento")],
    [["Ctrl", "K"], t("Todas las acciones")],
    [["Ctrl", "G"], t("Organizar páginas")],
    [["Ctrl", "Z"], t("Deshacer")],
    [["Ctrl", "Y"], t("Rehacer")],
    [["Ctrl", "W"], t("Cerrar pestaña")],
    [["Ctrl", "Tab"], t("Siguiente pestaña")],
    [["Ctrl", "+"], t("Acercar")],
    [["Ctrl", "−"], t("Alejar")],
    [["Ctrl", "0"], t("Ajustar al ancho")],
    [["Ctrl", "1"], t("Tamaño real")],
    [["←", "→"], t("Página anterior y siguiente")],
    [["F4"], t("Panel lateral")],
    [["F5"], t("Presentación")],
    [["F11"], t("Modo lectura")],
    [["Espacio"], t("Mover la página con el ratón")],
    [["V"], t("Seleccionar texto")],
    [["H"], t("Resaltar")],
    [["U"], t("Subrayar")],
    [["S"], t("Tachar texto")],
    [["N"], t("Nota")],
    [["T"], t("Texto")],
    [["P"], t("Dibujar")],
    [["R"], t("Formas")],
    [["E"], t("Goma")],
    [["F"], t("Firmar")],
    [["X"], t("Tachado seguro")],
    [["M"], t("Medir")],
  ]);
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && oncerrar()} onfocus={mirar} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="velo" onclick={oncerrar}>
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <div class="modal ajustes" role="dialog" aria-modal="true" aria-label={t("Ajustes")} tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === "Escape" && oncerrar()}>
    <div class="lado">
      <span class="marca">tuna-pdf<i>.</i></span>
      {#each PESTANAS as p (p.id)}
        <button type="button" class="tab" class:activa={pestana === p.id} onclick={() => (pestana = p.id)}>
          <p.icono size={14} strokeWidth={1.9} />{p.texto}
        </button>
      {/each}
    </div>

    <div class="cuerpo">
      <div class="cab">
        <h2>{pestana === "ajustes" ? t("Ajustes") : pestana === "atajos" ? t("Atajos") : ""}</h2>
        <button type="button" class="cerrar" title={t("Cerrar")} aria-label={t("Cerrar")} onclick={oncerrar}><X size={13} strokeWidth={2} /></button>
      </div>

      <div class="scroll" class:sinbarra={pestana === "acerca"}>
        {#if pestana === "ajustes"}
          {#each filas as f (f.eti)}
            <div class="opcion">
              <span class="txt">
                <span class="eti">{f.eti}</span>
                {#if f.pista}<span class="pista">{f.pista}</span>{/if}
              </span>
              <Segmentado etiqueta={f.eti} opciones={f.opciones} valor={f.valor} onelegir={f.elegir} ancho={f.ancho} />
            </div>
          {/each}
          <div class="opcion">
            <span class="txt">
              <span class="eti">{t("App para abrir PDF")}</span>
              <span class="pista">
                {#if pred?.nuestra}{t("tuna-pdf ya abre tus PDF.")}{:else if pred?.actual}{t("Ahora los abre {app}.", { app: pred.actual })}{:else}{t("Windows no tiene ninguna elegida.")}{/if}
              </span>
            </span>
            {#if !pred?.nuestra}<button type="button" class="boton" onclick={() => invocar("hacer_predeterminada")}>{t("Hacer predeterminada")}</button>{/if}
          </div>
          <div class="opcion">
            <span class="txt">
              <span class="eti">{t("Buscar actualizaciones")}</span>
              <span class="pista">{t("Al abrir, pregunta a GitHub si hay versión nueva. Es lo único que se conecta.")}</span>
            </span>
            <Segmentado etiqueta={t("Buscar actualizaciones")} opciones={[{ valor: true, etiqueta: t("Sí") }, { valor: false, etiqueta: t("No") }]} valor={ajustes.buscarActualizaciones} onelegir={(v) => poner("buscarActualizaciones", v)} />
          </div>
          <div class="opcion">
            <span class="txt">
              <span class="eti">{t("Firma guardada")}</span>
              <span class="pista">{ajustes.firma?.trazos?.length ? t("Se pone con la herramienta Firmar (F).") : t("Todavía no has dibujado tu firma.")}</span>
            </span>
            {#if ajustes.firma?.trazos?.length}<button type="button" class="boton" onclick={() => ((ajustes.firma = null), guardar())}>{t("Borrar firma")}</button>{/if}
          </div>
          <div class="opcion">
            <span class="txt">
              <span class="eti">{t("Recientes")}</span>
              <span class="pista">{t("{n} archivos en la pantalla de inicio.", { n: ajustes.recientes.length })}</span>
            </span>
            <button type="button" class="boton" disabled={!ajustes.recientes.length} onclick={() => ((ajustes.recientes = []), guardar())}>{t("Vaciar")}</button>
          </div>
        {:else if pestana === "atajos"}
          <div class="atajos">
            {#each ATAJOS as [teclas, que]}
              <span class="teclas">{#each teclas as k}<kbd>{k}</kbd>{/each}</span>
              <span class="que">{que}</span>
            {/each}
          </div>
        {:else}
          <div class="acerca">
            <img src={logo} alt="" width="72" height="72" draggable="false" />
            <span class="nombre">
              <span class="marca grande">tuna-pdf<i>.</i></span>
              <span class="ver">{version && `v${version}`}</span>
            </span>
          </div>
          <p class="tagline">{t("Lector y editor de PDF rápido, sin cuentas ni nube. Lee, busca, anota, firma, organiza y protege tus PDF.")}</p>
          <div class="enlaces">
            <div class="enlace">
              <span>
                {#if nueva.estado === "buscando"}{t("Buscando…")}
                {:else if nueva.estado === "nada"}{t("Tienes la última versión.")}
                {:else if nueva.estado === "disponible"}{t("tuna-pdf {v} disponible", { v: nueva.version })}
                {:else if nueva.estado === "error"}{t("No se ha podido consultar GitHub.")}
                {:else}{t("Actualizaciones")}{/if}
              </span>
              <button type="button" class="link" disabled={["buscando", "bajando", "instalando"].includes(nueva.estado)} onclick={() => buscarApp(true)}>{t("Buscar ahora")}</button>
            </div>
            <div class="enlace"><span>{t("Motor de PDF")}</span><span class="mono">PDFium (BSD)</span></div>
            <div class="enlace"><span>{t("Edición avanzada")}</span><span class="mono">lopdf (MIT)</span></div>
            <div class="enlace">
              <span>{t("¿Te gusta? Invita a un café")}</span>
              <button type="button" class="link" onclick={() => invocar("abrir_url", { url: "https://ko-fi.com/atunfrito" })}>ko-fi.com/atunfrito <ArrowUpRight size={12} strokeWidth={2} /></button>
            </div>
          </div>
          <div class="firma-pie">
            <span class="marca cueva">hecho en la cueva</span>
            <span class="copy">© AtunFrito</span>
          </div>
        {/if}
      </div>
    </div>
  </div>
</div>

<style>
  .ajustes { width: 680px; height: 560px; max-height: calc(100% - 40px); display: grid; grid-template-columns: 170px minmax(0, 1fr); }
  .lado { background: var(--side); border-right: 1px solid var(--line); padding: 16px 10px; display: flex; flex-direction: column; gap: 2px; }
  .lado .marca { padding: 0 10px 10px; font-size: 20px; }
  .tab {
    display: flex; align-items: center; gap: 9px; height: 30px; padding: 0 10px; border: 0; border-radius: 6px; background: transparent;
    color: var(--ink2); font: 500 var(--fs-body) var(--sans); text-align: left; transition: background-color .15s, color .15s;
  }
  .tab :global(svg) { opacity: 0.7; }
  .tab:hover { background: var(--hov); }
  .tab.activa { background: var(--chip); color: var(--ink); font-weight: 600; }
  .tab.activa :global(svg) { opacity: 1; }
  .cuerpo { min-height: 0; display: flex; flex-direction: column; }
  .cab { flex: none; padding: 14px 14px 10px 26px; }
  .scroll {
    flex: 1; min-height: 0; overflow-y: auto; scrollbar-gutter: stable; scrollbar-color: var(--off) transparent;
    margin: 0 6px 10px 0; padding: 4px 14px 12px 26px; display: flex; flex-direction: column; gap: 14px;
  }
  .scroll.sinbarra { scrollbar-width: none; }
  .scroll > :global(*) { flex-shrink: 0; }
  .atajos { display: grid; grid-template-columns: auto 1fr; gap: 10px 14px; font-size: var(--fs-body); color: var(--ink2); }
  .teclas { justify-self: start; display: flex; gap: 3px; }
  .que { align-self: center; }
  kbd {
    min-width: 20px; height: 20px; padding: 0 5px; border-radius: 5px; background: var(--chip); box-shadow: inset 0 -1px 0 var(--line2);
    font: 600 var(--fs-meta) var(--sans); color: var(--ink); display: inline-flex; align-items: center; justify-content: center;
  }
  .acerca { display: flex; align-items: center; gap: 16px; }
  .acerca img { display: block; }
  .nombre { display: flex; flex-direction: column; gap: 4px; }
  .grande { font-size: 32px; }
  .ver { font: 500 var(--fs-small) var(--mono); color: var(--ink2); }
  .tagline { margin: 0; font-size: var(--fs-body); line-height: 1.5; color: var(--ink2); }
  .enlaces { display: flex; flex-direction: column; gap: 8px; padding-top: 12px; border-top: 1px solid var(--line); }
  .enlace { display: flex; align-items: center; justify-content: space-between; gap: 12px; font-size: var(--fs-small); color: var(--ink2); }
  .mono { font: 500 var(--fs-small) var(--mono); color: var(--ink); }
  .link {
    display: inline-flex; align-items: center; gap: 3px; padding: 0; border: 0; background: transparent; color: var(--ink);
    font: 600 var(--fs-small) var(--sans); text-decoration: underline; text-decoration-color: var(--line2); text-underline-offset: 3px;
  }
  .link:hover { text-decoration-color: var(--ink); }
  .firma-pie { margin-top: auto; display: flex; align-items: flex-end; justify-content: space-between; }
  .cueva { font-size: var(--fs-title); color: var(--red); }
  .copy { font: 400 var(--fs-meta) var(--mono); color: var(--ink3); }
</style>
