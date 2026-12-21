<script>
  // Riel de la derecha, como en PdfCraft: arriba abre los paneles (comentarios,
  // marcadores, páginas, capas y adjuntos, buscar); abajo, página y zoom.
  import { MessageSquare, Bookmark, Images, Paperclip, Search, ChevronUp, ChevronDown, ZoomIn, ZoomOut, MoveHorizontal, Maximize, Columns2 } from "@lucide/svelte";
  import { doc, irA, zoomPaso, ponerZoom } from "../lib/pdf.svelte.js";
  import { ajustes, guardar } from "../lib/ajustes.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { p } = $props();

  const PANELES = $derived([
    { id: "comentarios", icono: MessageSquare, titulo: t("Comentarios") },
    { id: "marcadores", icono: Bookmark, titulo: t("Marcadores") },
    { id: "miniaturas", icono: Images, titulo: t("Páginas") },
    { id: "archivo", icono: Paperclip, titulo: t("Capas y adjuntos") },
  ]);
  function abrirPanel(id) {
    ajustes.panel = ajustes.panel === id ? null : id;
    guardar();
  }

  const n = $derived(p.paginas.length);
  const etiqueta = $derived(p.paginas[p.vista.pagina]?.label ?? "");
  let campo = $state("");
  $effect(() => {
    campo = etiqueta;
  });
  function ir() {
    const v = campo.trim();
    let i = p.paginas.findIndex((x) => x.label === v);
    if (i < 0 && /^\d+$/.test(v)) i = Number(v) - 1;
    if (i >= 0 && i < n) irA(i);
    else campo = etiqueta;
  }
  const paso = $derived(p.vista.modo === "doble" ? 2 : 1);
</script>

<nav class="riel">
  {#each PANELES as x (x.id)}
    <button type="button" class="ico" class:activo={ajustes.panel === x.id} title={x.titulo} onclick={() => abrirPanel(x.id)}>
      <x.icono size={17} strokeWidth={1.75} />
    </button>
  {/each}
  <button type="button" class="ico" class:activo={doc.buscar} title={t("Buscar (Ctrl F)")} onclick={() => (doc.buscar = !doc.buscar)}><Search size={17} strokeWidth={1.75} /></button>

  <span class="hueco"></span>

  <input
    class="pagina num"
    bind:value={campo}
    onkeydown={(e) => e.key === "Enter" && (ir(), e.target.blur())}
    onblur={() => (campo = etiqueta)}
    onfocus={(e) => e.target.select()}
    aria-label={t("Página")}
  />
  <span class="total num">{n}</span>
  <button type="button" class="ico" title={t("Página anterior (←)")} onclick={() => irA(p.vista.pagina - paso)} disabled={p.vista.pagina === 0}><ChevronUp size={17} strokeWidth={1.75} /></button>
  <button type="button" class="ico" title={t("Página siguiente (→)")} onclick={() => irA(p.vista.pagina + paso)} disabled={p.vista.pagina >= n - 1}><ChevronDown size={17} strokeWidth={1.75} /></button>
  <span class="linea"></span>
  <button type="button" class="zoom num" title={t("Tamaño real (Ctrl 1)")} onclick={() => ponerZoom(1)}>{Math.round(p.vista.zoom * 100)}%</button>
  <button type="button" class="ico" title={p.vista.ajuste === "ancho" ? t("Página entera") : t("Ajustar al ancho (Ctrl 0)")} onclick={() => (p.vista.ajuste = p.vista.ajuste === "ancho" ? "pagina" : "ancho")}>
    {#if p.vista.ajuste === "ancho"}<Maximize size={16} strokeWidth={1.75} />{:else}<MoveHorizontal size={16} strokeWidth={1.75} />{/if}
  </button>
  <button type="button" class="ico" class:activo={p.vista.modo === "doble"} title={t("Dos páginas")} onclick={() => (p.vista.modo = p.vista.modo === "doble" ? "continua" : "doble")}><Columns2 size={16} strokeWidth={1.75} /></button>
  <button type="button" class="ico" title={t("Acercar (Ctrl +)")} onclick={() => zoomPaso(1)}><ZoomIn size={17} strokeWidth={1.75} /></button>
  <button type="button" class="ico" title={t("Alejar (Ctrl −)")} onclick={() => zoomPaso(-1)}><ZoomOut size={17} strokeWidth={1.75} /></button>
</nav>

<style>
  .riel {
    width: 48px; flex: none; display: flex; flex-direction: column; align-items: center; gap: 4px; padding: 10px 0 12px;
    background: var(--win); border-left: 1px solid var(--line);
  }
  .riel .ico { width: 34px; height: 34px; padding: 0; border-radius: 10px; }
  .hueco { flex: 1; }
  .pagina {
    width: 36px; height: 30px; text-align: center; border: 0; border-radius: 8px; background: var(--field); color: var(--ink);
    box-shadow: 0 0 0 1px var(--line2); font: 600 var(--fs-small) var(--sans); outline: 0; padding: 0;
  }
  .pagina:focus { box-shadow: 0 0 0 1.5px var(--ink3); }
  .total { font-size: var(--fs-meta); color: var(--ink3); margin-bottom: 2px; }
  .linea { width: 22px; height: 1px; background: var(--line2); margin: 6px 0; }
  .zoom { width: 44px; height: 26px; padding: 0; border: 0; border-radius: 999px; background: transparent; color: var(--ink2); font: 600 var(--fs-meta) var(--sans); }
  .zoom:hover { background: var(--hov); color: var(--ink); }
</style>
