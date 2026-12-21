<script>
  // Panel de la derecha (se abre desde el riel): comentarios, marcadores,
  // páginas o capas y adjuntos. Con su título y su botón de cerrar.
  import { X, BookmarkPlus } from "@lucide/svelte";
  import Miniaturas from "./Miniaturas.svelte";
  import Marcador from "./Marcador.svelte";
  import PanelComentarios from "./PanelComentarios.svelte";
  import PanelArchivo from "./PanelArchivo.svelte";
  import { ajustes, guardar } from "../lib/ajustes.svelte.js";
  import { cambiar } from "../lib/pdf.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { p } = $props();

  const TITULOS = { comentarios: "Comentarios", marcadores: "Marcadores", miniaturas: "Páginas", archivo: "Capas y adjuntos" };
  const cerrar = () => ((ajustes.panel = null), guardar());

  // Marcadores: se edita una copia y se manda entera.
  const copia = () => JSON.parse(JSON.stringify(p.marcadores));
  function en(arbol, ruta) {
    let lista = arbol;
    for (const k of ruta.slice(0, -1)) lista = lista[k].h;
    return [lista, ruta.at(-1)];
  }
  const enviar = (lista) => cambiar(p, "poner_marcadores", { lista });
  function renombrar(ruta, titulo) {
    const a = copia();
    const [l, k] = en(a, ruta);
    l[k].t = titulo;
    enviar(a);
  }
  function borrar(ruta) {
    const a = copia();
    const [l, k] = en(a, ruta);
    l.splice(k, 1);
    enviar(a);
  }
  function anadir() {
    const a = copia();
    const pg = p.vista.pagina;
    const k = a.findIndex((m) => m.p != null && m.p > pg);
    a.splice(k < 0 ? a.length : k, 0, { t: `${t("Página")} ${p.paginas[pg].label}`, p: pg, h: [] });
    enviar(a);
  }
</script>

<aside class="panel">
  <div class="cab">
    <h2>{t(TITULOS[ajustes.panel])}</h2>
    {#if ajustes.panel === "marcadores"}
      <button type="button" class="ico mas" title={t("Añadir marcador en esta página")} onclick={anadir}><BookmarkPlus size={15} strokeWidth={1.9} /></button>
    {/if}
    <button type="button" class="cerrar" title={t("Cerrar")} aria-label={t("Cerrar")} onclick={cerrar}><X size={13} strokeWidth={2} /></button>
  </div>
  {#key ajustes.panel}
  <div class="cuerpo">
  {#if ajustes.panel === "marcadores"}
    <div class="arbol">
      {#each p.marcadores as m, k}
        <Marcador {m} {p} ruta={[k]} onrenombrar={renombrar} onborrar={borrar} />
      {:else}
        <p class="vacio">{t("Este PDF no tiene marcadores.")}</p>
      {/each}
    </div>
  {:else if ajustes.panel === "comentarios"}
    <PanelComentarios {p} />
  {:else if ajustes.panel === "archivo"}
    <PanelArchivo {p} />
  {:else}
    <Miniaturas {p} />
  {/if}
  </div>
  {/key}
</aside>

<style>
  .panel { width: 280px; flex: none; display: flex; flex-direction: column; background: var(--side); border-left: 1px solid var(--line); min-height: 0; }
  .cab { display: flex; align-items: center; gap: 4px; padding: 14px 12px 8px 18px; }
  h2 { margin: 0 auto 0 0; font-size: var(--fs-lead); font-weight: 700; letter-spacing: -0.01em; }
  .mas { height: 28px; min-width: 28px; padding: 0; }
  .cuerpo { flex: 1; min-height: 0; display: flex; flex-direction: column; animation: tr-entra-d .22s ease-out; }
  @keyframes tr-entra-d { from { opacity: 0; translate: 6px 0; } to { opacity: 1; translate: 0 0; } }
  .arbol { flex: 1; overflow-y: auto; padding: 0 8px 14px; }
  .vacio { color: var(--ink3); font-size: var(--fs-small); padding: 0 10px; }
</style>
